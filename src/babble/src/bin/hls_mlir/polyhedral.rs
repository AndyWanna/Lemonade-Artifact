use babble::det::{HashMap, HashSet};
use babble::{
    ast_node::{AstNode, Expr, Pretty}, isl::{isl_union_set, isl_union_map, isl_union_set_to_str, isl_union_map_to_str, isl_ctx, isl_union_set_read_from_str, isl_union_map_read_from_str, isl_schedule, isl_union_map_copy, isl_schedule_constraints_on_domain, isl_schedule_constraints_compute_schedule, isl_schedule_constraints_copy, isl_union_access_info_from_sink, isl_union_access_info_set_must_source, isl_union_access_info_set_kill, isl_union_access_info_set_schedule, isl_union_access_info_compute_flow, isl_union_flow_get_must_dependence, isl_schedule_constraints_set_validity, isl_schedule_constraints_set_coincidence, isl_ctx_alloc, isl_schedule_to_str},
};
use itertools::Itertools;
use crate::lang::{MLIRLang, MLIROps};
use regex::Regex;
use gcd::Gcd;
use clap::Parser;
use egg::{RecExpr, Id};
use std::{
    ffi::{CStr, CString},
    fmt::{self, Debug, Display, Formatter, Write},
};
use indexmap::{IndexMap, IndexSet};

use log::{debug, info, warn};

/// Sanitize MLIR-style identifiers/expressions so they are valid in ISL.
/// Currently this strips '%' characters and normalizes ':=' to '=' so
/// `%i + %N := 0` becomes `i + N = 0`.
fn sanitize_mlir_to_isl(s: &str) -> String {
    let no_at: String = s.chars().filter(|&c| c != '@').collect();
    let no_percent: String = no_at.replace("%", "v");
    let no_colon = no_percent.replace(":=", "=");

    // println!("before eq splitting: {no_colon}");

    let split_eq = no_colon.split('=').collect_vec();

    match split_eq.as_slice() {
        [lone_expr] => {(*lone_expr).to_string()},
        [_lhs, rhs] => {(*rhs).trim().to_string()},
        _ => {
            warn!("Got an MLIR Expression with more than one '='! Recieved: {s}");
            split_eq[1].trim().to_string() // this is the best guess as the to the rhs
        }
    }


}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct LoopIterator {
    name : String,
    lower_bound : String, // can be a symbolic parameter like N or an int like 3
    upper_bound : String,
    step : String,
    parent_loop_id : String, // The loop ID that generates this iterator
}

// impl LoopIterator {
    
// }


#[derive(Default, Debug, Clone, PartialEq, Eq)]
enum MemAccess {
    #[default]
    Read, 
    Write,
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Accessor {
    access_type : MemAccess,
    array_name : String,
    // iterators : Vec<LoopIterator>
    iterators : Vec<String>, // String represetnation of the index accesses so can include stuff like i + 1 
}

impl Accessor {
    #[must_use] 
    pub fn get_depth_string(&self, depth_map : &HashMap<String, usize>) -> Vec<String> {
        // println!{"indexes : {:?}", self.iterators};
        self.iterators
            .iter()
            .map(|s| {
                if let Some(depth) = depth_map.get(s) {
                    format!("iter-{depth}")
                } else {
                    s.clone()
                }
            })
            .collect()
    }
}

pub struct PolyIR {
    iterator_vars : Vec<LoopIterator>,
    // read_accesses : Vec<Accessor>,
    // write_accesses : Vec<Accessor>,
    top_id : String,  // Loop Name/ID of top loop
    children_ids : Vec<String>, // Loop Names/IDs of nested loops
    domain : *mut isl_union_set,
    read_accesses : *mut isl_union_map,
    write_accesses : *mut isl_union_map,
    kill_accesses : *mut isl_union_map,
    all_as_accessesors : Vec<Accessor>,
    var_depth_map : HashMap<String, usize> // var name to loop depth

}

impl Display for PolyIR {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let iter_var_string = format!("[{}]", self.iterator_vars.iter().map(|v| format!("{}:{}", v.name.clone(), v.parent_loop_id.clone())).collect_vec().join(","));
        let domain_str = unsafe {
            let raw = isl_union_set_to_str(self.domain);
            CStr::from_ptr(raw).to_string_lossy().into_owned()
        };
        let read_str = unsafe {
            let raw = isl_union_map_to_str(self.read_accesses);
            CStr::from_ptr(raw).to_string_lossy().into_owned()
        };
        let write_str = unsafe {
            let raw = isl_union_map_to_str(self.write_accesses);
            CStr::from_ptr(raw).to_string_lossy().into_owned()
        };

        write!(
            f,
            "Loop ID: {}, iter_vars {}, Domain Set: {}, Read Accesses: {}, Write Accesses: {}",
            self.top_id, iter_var_string, domain_str, read_str, write_str
        )
    }
}

impl Debug for PolyIR {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    } 
}


// impl Drop for PolyIR {
//     fn drop(&mut self) {
//         unsafe {
//             isl_union_map_free(self.read_accesses);
//             isl_union_map_free(self.write_accesses);
//             // domain owned by schedule constraint
//         }
//     }
// }

impl PolyIR {
    fn iters_to_domain_str(iterator_vars: &[LoopIterator]) -> String {
        
        let mut constraints = Vec::new(); // Captures Loop Bounds
        let mut exists_vars = Vec::new(); // Captures Loop Step
        let mut index_vars = Vec::new(); // Iterator Variables

        for (idx, iter_var) in iterator_vars.iter().enumerate(){
            // Iterator Names -> First Part of Domain String
            let var_name = &iter_var.name;
            index_vars.push(var_name.clone());

            // Iterator Bounds of String
            constraints.push(format!("{} <= {}", iter_var.lower_bound, var_name)); // lower bound constraint
            constraints.push(format!("{} < {}", var_name, iter_var.upper_bound)); // upper boound constraint

            // When Step is > 1 Need Exist Constraints
            if iter_var.step != "1" {
                let ex_var = format!("a{idx}");
                exists_vars.push(ex_var.clone());
                constraints.push(format!("{} = {} + {} * {}", var_name, iter_var.lower_bound, iter_var.step, ex_var));
            }
        }

        // create the init string
        let mut init_set_string  = format!("{{ [{}]", index_vars.join(","));

        // any exist vars from steps
        if exists_vars.is_empty() {
            init_set_string += " : ";
        } else {
            init_set_string += &format!(" : exists {} : ", exists_vars.join(", "));
        }

        // add the constraints
        init_set_string += &constraints.join(" and ");
        init_set_string += "}";
        debug!("{init_set_string}");

        init_set_string
        // Set::read_from_str(ctx, &set_str)
    }

    fn accessors_to_map_str(iterating_indices: &[LoopIterator], accessors: &[Accessor]) -> (String, String, String) {
        let mut reads_map_clauses = Vec::new();
        let mut writes_map_clauses = Vec::new();
        let mut kills_map_clauses = Vec::new();
    
        let mut read_metadata = HashMap::default();

        for acc in accessors.iter().rev() { // iterate through accessors in reverse due to top down nature of getting accesses
            let target_access: Vec<String> = acc.iterators.clone();
    
            // Example: [i,j,k] -> A[i,j]
            let clause = format!(
                "[{}] -> {}[{}]",
                iterating_indices.iter().map(|v| v.name.clone()).collect::<Vec<String>>().join(","),
                acc.array_name,
                target_access.join(",")
            );
            
            match acc.access_type {
                MemAccess::Read => {
                    reads_map_clauses.push(clause);
                    read_metadata.insert(acc.array_name.as_str(), acc.iterators.as_slice());
                }
                MemAccess::Write => {
                    writes_map_clauses.push(clause.clone()); // writes

                    // kills are typically writes
                    // check if we write to an access that is read during the loop which prevents it being killed

                    // to check the access we need to see if the array name and the indexors are the same

                    match read_metadata.get(acc.array_name.as_str()) {
                        Some(existing) if target_access.join(",") == (*existing).join(",") => {}
                        _ => kills_map_clauses.push(clause.clone()),
                    }

                },
            }


        }

        (
            format!("{{ {} }}", reads_map_clauses.join("; ")),
            format!("{{ {} }}", writes_map_clauses.join("; ")),
            format!("{{ {} }}", kills_map_clauses.join("; ")),
        )
    }


    #[must_use] 
    pub fn get_read_write_accessors(&self) -> (Vec<Accessor>, Vec<Accessor>) {
        let mut read_accessors = vec![]; 
        let mut write_accessors = vec![]; 
        for a in &self.all_as_accessesors {
            match a.access_type {
                MemAccess::Read => read_accessors.push(a.clone()),
                MemAccess::Write => write_accessors.push(a.clone()),
            }
        }

        (read_accessors, write_accessors)

    }

    pub fn new(ctx: * mut isl_ctx, iterator_vars: Vec<LoopIterator>, accesses : Vec<Accessor>) -> Self {
        
        // let raw_ctx = &mut ctx as *mut isl_ctx;
        
        let domain_set_str = PolyIR::iters_to_domain_str(&iterator_vars);
        debug!("ISL domain string: {domain_set_str}");
        let domain_c_str = CString::new(domain_set_str).unwrap();
        let domain_ptr = unsafe { isl_union_set_read_from_str(ctx, domain_c_str.as_ptr()) };

        let children_loops = iterator_vars.iter().map(|x| x.parent_loop_id.clone()).collect_vec();
        let loop_name = children_loops[0].clone();
        
        let (read_access_map_str_raw, write_access_map_str_raw, kill_access_map_str_raw) : (String, String, String) = PolyIR::accessors_to_map_str(&iterator_vars, &accesses);

        let read_access_map_str = read_access_map_str_raw;
        let write_access_map_str = write_access_map_str_raw;
        let kill_access_map_str = kill_access_map_str_raw;
        
        debug!("ISL read access map string: {read_access_map_str}");
        debug!("ISL write access map string: {write_access_map_str}");
        debug!("ISL kill access map string: {kill_access_map_str}");
        

        // println!("Read Accesses: {read_access_map_str}");
        // println!("Write Accesses: {write_access_map_str}");
        // println!("Kill Accesses: {kill_access_map_str}");

        let read_access_c_str = CString::new(read_access_map_str).unwrap();
        let read_accesses_ptr = unsafe { isl_union_map_read_from_str(ctx, read_access_c_str.as_ptr()) };

        let write_access_c_str = CString::new(write_access_map_str).unwrap();
        let write_accesses_ptr = unsafe { isl_union_map_read_from_str(ctx, write_access_c_str.as_ptr()) };

        let kill_access_c_str = CString::new(kill_access_map_str).unwrap();
        let kill_accesses_ptr = unsafe { isl_union_map_read_from_str(ctx, kill_access_c_str.as_ptr()) };

        assert!(!domain_ptr.is_null(), "Failed to parse ISL domain");
        assert!(!read_accesses_ptr.is_null(), "Failed to parse ISL Read Accesses");
        assert!(!write_accesses_ptr.is_null(), "Failed to parse ISL Write Accesses");
        assert!(!kill_accesses_ptr.is_null(), "Failed to parse ISL Write Accesses");

        // create the iter var name to depth map

        let var_depth_map: HashMap<String, usize> = iterator_vars.iter().enumerate().map(|(i, v)| (v.name.clone(), i)).collect();

        Self{ iterator_vars, 
                read_accesses: read_accesses_ptr, 
                write_accesses: write_accesses_ptr, 
                kill_accesses: kill_accesses_ptr,
                top_id: loop_name, 
                children_ids: children_loops,
                domain: domain_ptr,
                all_as_accessesors: accesses,
                var_depth_map
            }
    }

    pub fn get_schedule(&mut self) -> *mut isl_schedule {
        // let access_info = self.get_access_info();
        unsafe {
            // Create The Access Info Object
            
            let read_str = isl_union_map_to_str(isl_union_map_copy(self.read_accesses));
            let write_str = isl_union_map_to_str(isl_union_map_copy(self.write_accesses));
            let kill_str = isl_union_map_to_str(isl_union_map_copy(self.kill_accesses));
            
            // println!("Computed ISL Reads: {}", CStr::from_ptr(read_str).to_string_lossy());
            // println!("Computed ISL Writes: {}", CStr::from_ptr(write_str).to_string_lossy());
            // println!("Computed ISL Kills: {}", CStr::from_ptr(kill_str).to_string_lossy());
            
            let constraints = isl_schedule_constraints_on_domain(self.domain);
            let sched = isl_schedule_constraints_compute_schedule(isl_schedule_constraints_copy(constraints));

            let access_info = isl_union_access_info_from_sink(isl_union_map_copy(self.read_accesses));
            let access_info = isl_union_access_info_set_must_source(access_info, isl_union_map_copy(self.write_accesses));
            let access_info = isl_union_access_info_set_kill(access_info, isl_union_map_copy(self.kill_accesses));
            let access_info = isl_union_access_info_set_schedule(access_info, sched);

            assert!(!access_info.is_null(), "Failed to handle ISL Accesses");
            
            // let access_info_str = isl_union_access_info_to_str(access_info);
            // println!("Computed Access_info: {}", CStr::from_ptr(access_info_str).to_string_lossy());

            // Use Access Info to create Flow Object
            let flow = isl_union_access_info_compute_flow(access_info);
            assert!(!flow.is_null(), "Failed to create Flow from Access Info");

            // let flow_str = isl_union_flow_to_str(flow);
            // println!("Computed ISL Flow: {}", CStr::from_ptr(flow_str).to_string_lossy());
            // free(flow_str);
            
            // From Flow Get Dependencies
            let validity_deps = isl_union_flow_get_must_dependence(flow);
            assert!(!validity_deps.is_null(), "Failed to get Dependencies from Flow");

            // From Flow Get Dependencies
            let coincedence_deps = isl_union_flow_get_must_dependence(flow);
            assert!(!coincedence_deps.is_null(), "Failed to get Dependencies from Flow");


            // After computing flow:
            // let deps_str = isl_union_map_to_str(deps);
            // println!("Computed ISL dependencies: {}", CStr::from_ptr(deps_str).to_string_lossy());
            // free(deps_str);

            let constraints = isl_schedule_constraints_set_validity(constraints, isl_union_map_copy(validity_deps));
            let constraints = isl_schedule_constraints_set_coincidence(constraints, isl_union_map_copy(coincedence_deps));


            let true_sched = isl_schedule_constraints_compute_schedule(constraints);

            assert!(!true_sched.is_null(), "True Schedule Failed");

            // let sched_str = isl_schedule_to_str(true_sched);
            // println!("Computed ISL Schedule: {}", CStr::from_ptr(sched_str).to_string_lossy());

            // Compile Constraints and the Corresponding Schedule

            // let permutable = isl_schedule_constraints_get_coincidence(const)

            // isl_union_access_info_free(access_info);
            // isl_union_flow_free(flow);
            
            true_sched
            // isl_union_flow_free(flow);
            // isl_schedule_constraints_free(constraints);
            // isl_union_map_free(validity);
            // constraints
        }

        // printing a schedule:

        // let printer = isl_printer_to_str(ctx);
        // printer = printer.print_schedule(schedule);
        // let result_str = printer.get_str(); // Convert to Rust String if needed
    }

    // get the loop ranges for each loop 
    #[must_use] 
    pub fn get_ranges(&self) -> Option<Vec<usize>> {
        // self.iterator_vars.iter().map(|i| (i.upper_bound. - i.lower_bound) / i.step).collect_vec()
        let mut out_vec = vec![];
        for i in &self.iterator_vars {
            // Try to parse lower_bound, upper_bound, and step as usize
            match (
                i.lower_bound.parse::<i32>(),
                i.upper_bound.parse::<i32>(),
                i.step.parse::<i32>(),
            ) {
                (Ok(l), Ok(u), Ok(s)) => {
                    let range = (u - l / s) as usize; 
                    out_vec.push(range);
                },
                _ => return None,
            }
        }
        Some(out_vec)
    }

}

#[derive(Debug)]
struct LinExpr {
    coeff: i64,
    iter: Option<usize>,
    offset: i64,
}

fn parse_expr(s: &str) -> Option<LinExpr> {
    // allows optional whitespace, optional coeff "*", optional "+/-" offset
    // captures: 1=coeff, 2=iter-index, 3=offset with sign
    // e.g. "2*iter-3 + 5", "-iter-2-7"
    
    // println!("Access String: {s}");

    if s == "CONST" {
        return Some(LinExpr {coeff: 0, iter: None, offset: 0});
    }
    
    // Check if the string is just a number
    if let Ok(val) = s.trim().parse::<i64>() {
        return Some(LinExpr {coeff: 0, iter: None, offset: val});
    }

    lazy_static::lazy_static! {
        static ref RE: Regex = Regex::new(
            r"^\s*(?:(?P<c>[+-]?\d+)\s*\*\s*)?iter-(?P<i>\d+)\s*(?P<o_sign>[+-])?\s*(?P<o>\d+)?\s*$"
        ).unwrap();
    }

    let caps = RE.captures(s)?;
    let coeff = caps.name("c")
        .map_or(1, |m| m.as_str().parse::<i64>().unwrap());
    let iter = caps.name("i")?.as_str().parse::<usize>().ok()?;
    let offset = if let Some(o) = caps.name("o") {
        let v = o.as_str().parse::<i64>().unwrap();
        if caps.name("o_sign").map_or("", |m| m.as_str()) == "-" {
            -v
        } else {
            v
        }
    } else {
        0
    };

    // println!("Expr is {coeff} * {iter} + {offset}");

    Some(LinExpr { coeff, iter: Some(iter), offset })
}


/// Given a list of accesses `accs` (each a Vec<String>) whose length is
/// `orig_len`, and a shorter list `shorter` whose length is `shorter.len()`,
/// produce *one* padded version of `shorter` of total length `orig_len`,
/// by inserting `prepend` copies of `"CONST"` at the front and
/// the remaining at the back.
fn pad_with_const(
    shorter: &[String],
    orig_len: usize,
    prepend: usize,
) -> Vec<String> {
    let suffix = orig_len - prepend - shorter.len();
    let mut r = Vec::with_capacity(orig_len);
    r.extend(std::iter::repeat_n("CONST".to_string(), prepend));
    r.extend(shorter.to_vec());
    r.extend(std::iter::repeat_n("CONST".to_string(), suffix));
    r
    // out
}

// for a particular pair of lists of array accesses, return a possible forward/backward array mapping, if it exists
fn find_iter_mapping_accesses(
    a1: &[Vec<String>],
    a2: &[Vec<String>],
) -> 
    Option<(HashMap<usize, usize>, 
            HashMap<usize, Option<usize>>)>
{
    let mut forward : HashMap<usize, usize> = HashMap::default();
    let mut backward : HashMap<usize, Option<usize>>= HashMap::default();

    for (accessor_dims1, accessor_dims2) in a1.iter().zip(a2.iter()) {
        for (s1, s2) in accessor_dims1.iter().zip(accessor_dims2.iter()) {

            let e1 = parse_expr(s1)?;
            let e2 = parse_expr(s2)?;
            
            
            // check or insert forward mapping
            // check if this is a true loop index or a CONST pad
            if let Some(loop_2_iter) = &e2.iter {
                if let Some(loop_1_iter) = &e1.iter {   
                    
                    // must match structurally if both are iterators
                    if e1.coeff != e2.coeff || e1.offset != e2.offset {
                        return None
                    }

                    // check or insert forward mapping
                    if let Some(&dst) = forward.get(loop_1_iter) {
                        if dst != *loop_2_iter { return None }
                    } else {
                        // ensure injective
                        if backward.contains_key(loop_2_iter) {
                            return None
                        }
                        forward.insert(*loop_1_iter, *loop_2_iter);
                        backward.insert(*loop_2_iter, Some(*loop_1_iter));
                    }
                } else {
                    // check or insert forward mapping
                    if let Some(&dst) = backward.get(loop_2_iter) {
                        if dst.is_some(){ return None }
                    } else {
                        // When going one from a loop_iter to None its ok if multiple map to None
                        // if backward.contains_key(loop_2_iter) {
                        //     return false
                        // }
                        // forward.insert(*loop_1_iter, None);
                        backward.insert(*loop_2_iter, None);
                    }
                }
            }
        }
    }

    Some((forward, backward))
}

/// Try to find a permutation `f: usize→usize` such that
/// applying it to every `iter` in `a1` makes it equal to the corresponding
/// access in `a2`. Returns `Some(map)` if it exists, or `None`.
/// 
/// In the Multi Dimensional Case we will return a vec of potential mappings
/// The vec will be option<usize>  where None implies the\\
/// By definition `a2.len()` >= `a1.len()`
fn find_iter_mapping(
    a1: &[Vec<String>],
    a2: &[Vec<String>],
) -> Vec<Vec<usize>> {

    let mut possible_accessors = vec![];
    // println!("Input Accessors {a1:?} -- {a2:?}");

    for (accessor_dims1, accessor_dims2) in a1.iter().zip(a2.iter()) {
        let dim_diff = (accessor_dims2.len() as isize) - (accessor_dims1.len() as isize);
        
        // println!("{dim_diff}");

        let possible_paddings = if dim_diff > 0 { // s.len() < accessor_dims2.len()
            (0..=dim_diff).map(|p| // All ways we can pad s with 0s to match accessor_dims2 accessors 
                (pad_with_const(accessor_dims1.as_slice(), accessor_dims2.len(), p as usize), 
                accessor_dims2.to_owned())
            ).collect_vec()            
        } else if dim_diff < 0 {
            (0..=-dim_diff).map(|p| // All ways we can pad s with 0s to match accessor_dims2 accessors 
                (pad_with_const(accessor_dims2.as_slice(), accessor_dims1.len(), p as usize), 
                accessor_dims1.to_owned())
            ).collect_vec()
        } else {
            vec![(accessor_dims1.to_owned(), accessor_dims2.to_owned())]
        };

        possible_accessors.push(possible_paddings);
    }

    let mut all_mappings = vec![];

    // Use multi_cartesian_product to generate all possible combinations
    let all_combinations = possible_accessors.into_iter()
        .multi_cartesian_product();
    
    // Try each combination of padded accessors until we find a valid mapping
    for combination in all_combinations {
        let padded_a1 = combination.iter().map(|(a, _)| a.clone()).collect_vec();
        let padded_a2 = combination.iter().map(|(_, b)| b.clone()).collect_vec();
        
        // println!("Comparing {padded_a1:?} -- {padded_a2:?}");

        if let Some((forward, backward)) = find_iter_mapping_accesses(&padded_a1, &padded_a2){
            
            let some_count_forward = forward.values().count();
            let some_count_backward = backward.values().filter(|&&v| v.is_some()).count();
            
            if some_count_forward != some_count_backward {
                continue;
            }

            // build the Vec<usize> result
            if let Some(max_src) = forward.keys().max() {
                let mut map_vec = vec![0; max_src + 1];
                for (&src, &dst) in &forward {
                    map_vec[src] = dst;
                }
                // println!("Found Mapping! {map_vec:?}");
                all_mappings.push(map_vec);
            }

        }
    }

    all_mappings

}

// TODO;
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct LoopGrouping {
    // group of matched loop construct to be tiled
    // The looping
    // The Mapping - 2D Matrix in Notes
    // read_accesses : *mut isl_union_map,
    // write_accesses : *mut isl_union_map,
    loop_aligned_ordering : IndexMap<String, Vec<Option<usize>>>, // Option bc we want a None to highlight loops of diff dimensions.
    all_accessors : Vec<Accessor>,
    // write_accessors : Vec<Accessor>,
    // primary_mapping : HashMap<String, usize>,
    depth_accesses : Vec<Vec<String>>,
    max_len : usize,
    

    // Says how a a nested loop maps onto the original loops
    /* LOOP ALIGNED ORDERING // an insert 
    loop1: [0, 1, ... , N-1] // Where N is the number of nested loops
    loop2: [_, _, _, ... , N-1] // Permutation of 1 ... N based on the order of loops in this chunk of code 
    loop3: [_, ... M] if can match but different number of nested loops go to M - we will somehow need to sort this (im thinking place holder 0s?)
    
     */
}

// TODO;
impl LoopGrouping {
    // Create a new loop group
    #[must_use] 
    pub fn new(poly_loop : &PolyIR, loop_name : &str) -> Self {
        // let (mut read_accessors, mut write_accessors) = poly_loop.get_read_write_accessors(); 

        let all_accessors = poly_loop.all_as_accessesors.as_slice();
        let loop_length = poly_loop.iterator_vars.len();
        let mut loop_aligned_ordering = IndexMap::new();
        loop_aligned_ordering.insert(loop_name.to_string(), (0 .. loop_length).map(Some).collect::<Vec<_>>());
        let primary_mapping = &poly_loop.var_depth_map;
        
        let depth_accesses = all_accessors.iter().map(|acc| acc.get_depth_string(primary_mapping)).collect_vec();
        // let depth_write = write_accessors.iter_mut().map(|acc| acc.get_depth_string(&primary_mapping)).collect_vec();

        Self {
            all_accessors : all_accessors.to_vec(),
            loop_aligned_ordering,
            // primary_mapping : primary_mapping.clone(),
            depth_accesses,
            max_len : loop_length
        }
    }

    // Add a loop to this group, true is can be added with a mapping, false if cannot
    pub fn try_add(&mut self, poly_loop : &PolyIR, loop_name : &str) -> bool { // probably not bool but the mapping

        // ok need to compare the read and write accesses first
        let other_accessors = poly_loop.all_as_accessesors.as_slice();
        let other_depth_map = &poly_loop.var_depth_map;
        let other_depth_accesses = other_accessors.iter().map(|acc| acc.get_depth_string(other_depth_map)).collect_vec();
        // let other_depth_write = other_write_accessors.iter_mut().map(|acc| acc.get_depth_string(&other_depth_map)).collect_vec();

        let iter_mapping = find_iter_mapping(&other_depth_accesses, &self.depth_accesses);
        let mapped = !iter_mapping.is_empty();

        // match iter_mapping {
        //     Some(m) => {self.loop_aligned_ordering.insert(loop_name.to_string(), m); true}
        //     None => {false}
        // }

        
        for m in iter_mapping {
            let mut option_m: Vec<Option<usize>> = Vec::with_capacity(self.max_len);
            option_m.extend(m.iter().map(|&val| Some(val)));
            option_m.resize(self.max_len, None);
            self.loop_aligned_ordering.insert(loop_name.to_string(), option_m);
        }

        mapped // if iter mapping len is 0 no mapping exists
    } 

    // get a vector of strings of loops in the loop grouping
    #[must_use] 
    pub fn get_loop_names(&self) -> Vec<String> {
        self.loop_aligned_ordering.keys().map(std::string::ToString::to_string).collect_vec()
    }
    
    // Apply a permutation to all reorder indices in the loop group
    pub fn apply_permutation(&mut self, permutation: &[usize]) {
        for (_, reorder_index) in &mut self.loop_aligned_ordering {
            // Permute the reorder indices using the permutation
            *reorder_index = reorder_index.iter().map(|p| 
            p.map(|idx| permutation[idx])
            ).collect();
        }
    }
    // pub fn get_tiled_loops() -> Vec<PolyIR>; // Get the tiled and reorder loop impls that match
}

pub struct LoopAnalysisManager {
    ctx : *mut isl_ctx,
    loop_groups : Vec<LoopGrouping>,
    loops : HashMap<String, PolyIR>, // Map from loop id to its poly_ir representations
    /// Loops placed first among loops of equal depth when grouping (see
    /// `group_loops`): the first loop to open a group is its reference.
    front : Vec<String>,
}



fn permute_vec<T>(input_vec :&[T], perumtation: &[usize], fill : T, out_len : usize) -> Vec<T> where T:Clone {
    let mut output_vec = vec![fill; out_len];
    for(val, pos) in input_vec.iter().zip(perumtation.iter()) {
        output_vec[*pos] = val.clone();
    }
    output_vec
}

fn permute_vec_back<T>(input_vec :&[T], perumtation: &[usize]) -> Vec<T> where T:Clone {
    let mut output_vec = input_vec.to_owned();
    // for(val, pos) in input_vec.iter().zip(perumtation.iter()) {
    //     output_vec[*pos] = val.clone();
    // }
    for(idx, pos) in perumtation.iter().enumerate() {
        output_vec[idx] = input_vec[*pos].clone();
    }
    output_vec
}       

fn get_true_order(order_vec : Vec<usize>, will_tile : Vec<bool>) -> Vec<usize> {
    // Write this function whihc should create the true reorder vector based on which will be tiled and which wont. 
    // [0, 3, 1, 2] , [true, true, false, true] -> [0, 1, 2, 3, 4, 5, 6] -> [0, 5, 3, 1, 6, 2, 4]

    let min_dep = *order_vec.iter().min().unwrap_or(&0);
    let aligned_order_vec = order_vec.iter().map(|x| *x - min_dep).collect_vec();

    let original_tiling_order = permute_vec_back(&will_tile, &aligned_order_vec);
    // println!("{original_tiling_order:?}");
    let mut loop_nums = vec![];
    let mut i : usize = 0;
    for tile_loop in original_tiling_order {
        let mut loops = vec![];
        
        loops.push(i); // the current loop
        i += 1;
        
        if tile_loop { // if it would be tiled, it creates another loop right after it
            loops.push(i);
            i += 1;
        }

        loop_nums.push(loops); // join in a vec as the original maps to this pair, and non-tile loops stay as 1. 
    }


    let mut outer_loops = vec![];
    let mut inner_loops = vec![];

    let mut true_loop_ordering = vec![0; aligned_order_vec.len()];

    // println!("aligned: {:?}", aligned_order_vec);
    // println!("will_tile: {:?}", will_tile);

    for (pos, p) in aligned_order_vec.iter().enumerate() {
        true_loop_ordering[*p] = pos;
    }

    for (tile_loop, loop_pos) in will_tile.iter().zip(true_loop_ordering) {
        let after_tiling_idx = loop_nums[loop_pos].clone(); // respect the loop reordering

        if *tile_loop { // these loops map to 2 one outer for the tile and one inner, these loop nums are stoed in the after tiling_idx vec generated above
            outer_loops.push(after_tiling_idx[0]);
            inner_loops.push(after_tiling_idx[1]);
        } else {
            inner_loops.push(after_tiling_idx[0]);
        }
    }

    // concat the two loops inner after the outer loop
    outer_loops.extend(inner_loops);
    outer_loops
}

fn gcd_combine_vec(vec_a : &[usize], vec_b : &[usize]) -> Vec<usize>{

    // if vec_a is empty return vec_b
    if vec_a.is_empty() {
        return vec_b.to_owned()
    }

    let mut output_vec = vec![];
    for(val1, val2) in vec_a.iter().zip(vec_b.iter()) {
        output_vec.push(val1.gcd(*val2));
    }
    
    // // If vec_a has more elements than vec_b, handle the remaining elements
    // if vec_a.len() > vec_b.len() {
    //     // Add remaining elements from vec_a (starting at vec_b's length)
    //     output_vec.extend_from_slice(&vec_a[vec_b.len()..]);
    // }
    
    output_vec
}

fn max_combine_vec(vec_a : &[usize], vec_b : &[usize]) -> Vec<usize>{

    // if vec_a is empty return vec_b
    if vec_a.is_empty() {
        return vec_b.to_owned()
    }

    let mut output_vec = vec![];
    for(val1, val2) in vec_a.iter().zip(vec_b.iter()) {
        output_vec.push((*val1).max(*val2));
    }
    
    // // If vec_a has more elements than vec_b, handle the remaining elements
    // if vec_a.len() > vec_b.len() {
    //     // Add remaining elements from vec_a (starting at vec_b's length)
    //     output_vec.extend_from_slice(&vec_a[vec_b.len()..]);
    // }
    
    output_vec
}


impl Default for LoopAnalysisManager {
    fn default() -> Self {
        Self::new()
    }
}

impl LoopAnalysisManager {
    #[must_use] 
    pub fn new() -> Self {
        Self {
            ctx : unsafe {isl_ctx_alloc()},
            loops : HashMap::default(),
            loop_groups : vec![],
            front : vec![]
        }
    }

    pub fn get_ctx(&mut self) -> *mut isl_ctx {
        self.ctx
    }

    pub fn add_loop(&mut self, poly_loop : PolyIR){
        let loop_id = poly_loop.top_id.clone();
        self.loops.insert(loop_id, poly_loop);
    }

    /// This will traverse a top-level loop node
    /// And return the polyIR by processing all its sub expressions
    /// it will also return all the visited sub-loops
    #[allow(clippy::too_many_lines)]
    fn make_poly_loop_from_recexpr(&self, loop_expr_pos: usize, top_rec_expr: &RecExpr<AstNode<MLIRLang>>) -> (PolyIR, Vec<usize>) {
        let rec_expr_slice = top_rec_expr.as_ref();

        let mut loop_subexprs = IndexSet::new(); // This index set contains all the expressions that are part of this loop
        loop_subexprs.insert(loop_expr_pos);
        let mut expr_traverser: usize = 0;

        let mut visited_loops = vec![];
        
        let mut loop_iterators = vec![]; // Iterators present in this loop expr
        let mut mem_accesses = vec![];

        while expr_traverser < loop_subexprs.len() {
            let &curr_pos = loop_subexprs.get_index(expr_traverser).expect("the traverse should be less than len by while check");
            let curr_node = &rec_expr_slice[curr_pos];

            match curr_node.operation().get_op() {
                MLIROps::ForLoop => {
                    visited_loops.push(curr_pos);

                    let inner_loop_name = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let iter_expr = &rec_expr_slice[usize::from(curr_node.args()[1])];
                    let lb_expr = &rec_expr_slice[usize::from(curr_node.args()[2])];
                    let ub_expr = &rec_expr_slice[usize::from(curr_node.args()[3])];
                    let stp_expr = &rec_expr_slice[usize::from(curr_node.args()[4])];
                    let body_expr = &rec_expr_slice[usize::from(curr_node.args()[5])];

                    assert!(matches!(inner_loop_name.operation().get_op(), MLIROps::Variable( _ )), "Iterator is not a Variable!");
                    assert!(matches!(iter_expr.operation().get_op(), MLIROps::Variable( _ )), "Iterator is not a Variable!");
                    assert!(matches!(lb_expr.operation().get_op(), MLIROps::Constant(_) | MLIROps::Variable( _ )), "Loop L Bound is not Variable or Constant!");
                    assert!(matches!(ub_expr.operation().get_op(), MLIROps::Constant(_) | MLIROps::Variable( _ )), "Loop U Bound is not Variable or Constant!");
                    assert!(matches!(stp_expr.operation().get_op(), MLIROps::Constant(_) | MLIROps::Variable( _ )), "Loop Step is not Variable or Constant!");

                    // info!("inner_loop_name: {inner_loop_name}");
                    // info!("iter_expr: {iter_expr}");
                    // info!("lb_expr: {lb_expr}");
                    // info!("ub_expr: {ub_expr}");
                    // info!("stp_expr: {stp_expr}");
                    // info!("body_expr: {body_expr}");

                    let loop_iter = LoopIterator{
                        name : sanitize_mlir_to_isl(&iter_expr.to_string()),
                        lower_bound : sanitize_mlir_to_isl(&lb_expr.to_string()),
                        upper_bound : sanitize_mlir_to_isl(&ub_expr.to_string()),
                        step : sanitize_mlir_to_isl(&stp_expr.to_string()),
                        parent_loop_id : inner_loop_name.to_string(),
                    };

                    loop_iterators.push(loop_iter); // iterators of this loop

                    // traverse the body of this loop next
                    let next_pos = usize::from(curr_node.args()[5]);
                    loop_subexprs.insert(next_pos); 
                },

                MLIROps::YieldForLoop => {
                    visited_loops.push(curr_pos);

                    let inner_loop_name = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let iter_expr = &rec_expr_slice[usize::from(curr_node.args()[1])];
                    let lb_expr = &rec_expr_slice[usize::from(curr_node.args()[2])];
                    let ub_expr = &rec_expr_slice[usize::from(curr_node.args()[3])];
                    let stp_expr = &rec_expr_slice[usize::from(curr_node.args()[4])];
                    let body_expr = &rec_expr_slice[usize::from(curr_node.args()[8])];

                    assert!(matches!(inner_loop_name.operation().get_op(), MLIROps::Variable( _ )), "Iterator is not a Variable!");
                    assert!(matches!(iter_expr.operation().get_op(), MLIROps::Variable( _ )), "Iterator is not a Variable!");
                    assert!(matches!(lb_expr.operation().get_op(), MLIROps::Constant(_) | MLIROps::Variable( _ )), "Loop L Bound is not Variable or Constant!");
                    assert!(matches!(ub_expr.operation().get_op(), MLIROps::Constant(_) | MLIROps::Variable( _ )), "Loop U Bound is not Variable or Constant!");
                    assert!(matches!(stp_expr.operation().get_op(), MLIROps::Constant(_) | MLIROps::Variable( _ )), "Loop Step is not Variable or Constant!");

                    // info!("inner_loop_name: {inner_loop_name}");
                    // info!("iter_expr: {iter_expr}");
                    // info!("lb_expr: {lb_expr}");
                    // info!("ub_expr: {ub_expr}");
                    // info!("stp_expr: {stp_expr}");
                    // info!("body_expr: {body_expr}");

                    let loop_iter = LoopIterator{
                        name : sanitize_mlir_to_isl(&iter_expr.to_string()),
                        lower_bound : sanitize_mlir_to_isl(&lb_expr.to_string()),
                        upper_bound : sanitize_mlir_to_isl(&ub_expr.to_string()),
                        step : sanitize_mlir_to_isl(&stp_expr.to_string()),
                        parent_loop_id : inner_loop_name.to_string(),
                    };

                    loop_iterators.push(loop_iter); // iterators of this loop

                    // traverse the body of this loop next
                    let next_pos = usize::from(curr_node.args()[8]);
                    loop_subexprs.insert(next_pos); 
                }
                
                // For all Load/Store We assume there is no further access (not technically true I think Load (Load A 0) 0) for e.g
                MLIROps::Load => { // Load A i
                    let array_var = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let index_rec_expr = top_rec_expr.extract(curr_node.args()[1]);
                    
                    let index_str = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_rec_expr)).to_string());

                    let index_iter_vars = vec![index_str];

                    let load_access = Accessor {
                        access_type : MemAccess::Read,
                        array_name : match array_var.operation().get_op() {
                            MLIROps::DBVar(ix) => format!("DB{}", ix.arg_pos),
                            _ => sanitize_mlir_to_isl(&array_var.to_string()),
                        },
                        iterators : index_iter_vars,
                    };

                    mem_accesses.push(load_access);
                }

                MLIROps::Load2D => { // Load A i j
                    let array_var = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let index_recexpr_0 = top_rec_expr.extract(curr_node.args()[1]);
                    let index_recexpr_1 = top_rec_expr.extract(curr_node.args()[2]);

                    let index_str_0 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_0)).to_string());
                    let index_str_1 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_1)).to_string());

                    assert!(matches!(array_var.operation().get_op(), MLIROps::Variable( _ ) | MLIROps::DBVar(_)), "Array Name is not a Variable or DBVar!");
                    
                    let index_iter_vars = vec![index_str_0, index_str_1];

                    // for loop_i in loop_iterators.clone(){
                    //     if index_var_0.to_string() == loop_i.name.clone() {
                    //         index_iter_vars[0] = loop_i.clone();
                    //     }

                    //     if index_var_1.to_string() == loop_i.name.clone() {
                    //         index_iter_vars[1] = loop_i.clone();
                    //     }
                    // }

                    let load_access = Accessor {
                        access_type : MemAccess::Read,
                        array_name : match array_var.operation().get_op() {
                            MLIROps::DBVar(ix) => format!("DB{}", ix.arg_pos),
                            _ => sanitize_mlir_to_isl(&array_var.to_string()),
                        },
                        iterators : index_iter_vars,
                    };

                    mem_accesses.push(load_access);

                }

                MLIROps::Store => { // Store A i x
                    let array_var = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let index_rec_expr = top_rec_expr.extract(curr_node.args()[1]);
                    
                    let next_pos = usize::from(curr_node.args()[2]); // this is the assignment variable
                    
                    let index_str = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_rec_expr)).to_string());

                    assert!(matches!(array_var.operation().get_op(), MLIROps::Variable( _ ) | MLIROps::DBVar(_)), "Array Name is not a Variable or DBVar!");
                    
                    let index_iter_vars = vec![index_str];

                    // for loop_i in loop_iterators.clone(){
                    //     if index_var.to_string() == loop_i.name {
                    //         index_iter_vars[0] = loop_i;
                    //     }
                    // }

                    let store_access = Accessor {
                        access_type : MemAccess::Write,
                        array_name : match array_var.operation().get_op() {
                            MLIROps::DBVar(ix) => format!("DB{}", ix.arg_pos),
                            _ => sanitize_mlir_to_isl(&array_var.to_string()),
                        },
                        iterators : index_iter_vars,
                    };

                    mem_accesses.push(store_access);
                    loop_subexprs.insert(next_pos); // the thing we are storing may have its own acceses i.e. S[0] = A[0]
                }

                MLIROps::Store2D => { // Store A i j x
                    let array_var = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let index_recexpr_0 = top_rec_expr.extract(curr_node.args()[1]);
                    let index_recexpr_1 = top_rec_expr.extract(curr_node.args()[2]);
                    let next_pos = usize::from(curr_node.args()[3]); // this is the assignment variable


                    let index_str_0 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_0)).to_string());
                    let index_str_1 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_1)).to_string());

                    assert!(matches!(array_var.operation().get_op(), MLIROps::Variable( _ ) | MLIROps::DBVar(_)), "Array Name is not a Variable or DBVar!");
                    
                    let index_iter_vars = vec![index_str_0, index_str_1];

                    let store_access = Accessor {
                        access_type : MemAccess::Write,
                        array_name : match array_var.operation().get_op() {
                            MLIROps::DBVar(ix) => format!("DB{}", ix.arg_pos),
                            _ => sanitize_mlir_to_isl(&array_var.to_string()),
                        },
                        iterators : index_iter_vars,
                    };

                    mem_accesses.push(store_access);
                    loop_subexprs.insert(next_pos);
                }

                MLIROps::Load3D => { // Load A i j k
                    let array_var = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let index_recexpr_0 = top_rec_expr.extract(curr_node.args()[1]);
                    let index_recexpr_1 = top_rec_expr.extract(curr_node.args()[2]);
                    let index_recexpr_2 = top_rec_expr.extract(curr_node.args()[3]);

                    let index_str_0 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_0)).to_string());
                    let index_str_1 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_1)).to_string());
                    let index_str_2 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_2)).to_string());

                    assert!(matches!(array_var.operation().get_op(), MLIROps::Variable( _ ) | MLIROps::DBVar(_)), "Array Name is not a Variable or DBVar!");
                    
                    let index_iter_vars = vec![index_str_0, index_str_1, index_str_2];

                    let load_access = Accessor {
                        access_type : MemAccess::Read,
                        array_name : match array_var.operation().get_op() {
                            MLIROps::DBVar(ix) => format!("DB{}", ix.arg_pos),
                            _ => sanitize_mlir_to_isl(&array_var.to_string()),
                        },
                        iterators : index_iter_vars,
                    };

                    mem_accesses.push(load_access);
                }

                MLIROps::Store3D => { // Store A i j k x
                    let array_var = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let index_recexpr_0 = top_rec_expr.extract(curr_node.args()[1]);
                    let index_recexpr_1 = top_rec_expr.extract(curr_node.args()[2]);
                    let index_recexpr_2 = top_rec_expr.extract(curr_node.args()[3]);
                    let next_pos = usize::from(curr_node.args()[4]); // this is the assignment variable

                    let index_str_0 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_0)).to_string());
                    let index_str_1 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_1)).to_string());
                    let index_str_2 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_2)).to_string());

                    assert!(matches!(array_var.operation().get_op(), MLIROps::Variable( _ ) | MLIROps::DBVar(_)), "Array Name is not a Variable or DBVar!");
                    
                    let index_iter_vars = vec![index_str_0, index_str_1, index_str_2];

                    let store_access = Accessor {
                        access_type : MemAccess::Write,
                        array_name : match array_var.operation().get_op() {
                            MLIROps::DBVar(ix) => format!("DB{}", ix.arg_pos),
                            _ => sanitize_mlir_to_isl(&array_var.to_string()),
                        },
                        iterators : index_iter_vars,
                    };

                    mem_accesses.push(store_access);
                    loop_subexprs.insert(next_pos);
                }

                MLIROps::Load4D => { // Load A i j k l
                    let array_var = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let index_recexpr_0 = top_rec_expr.extract(curr_node.args()[1]);
                    let index_recexpr_1 = top_rec_expr.extract(curr_node.args()[2]);
                    let index_recexpr_2 = top_rec_expr.extract(curr_node.args()[3]);
                    let index_recexpr_3 = top_rec_expr.extract(curr_node.args()[4]);

                    let index_str_0 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_0)).to_string());
                    let index_str_1 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_1)).to_string());
                    let index_str_2 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_2)).to_string());
                    let index_str_3 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_3)).to_string());

                    assert!(matches!(array_var.operation().get_op(), MLIROps::Variable( _ ) | MLIROps::DBVar(_)), "Array Name is not a Variable or DBVar!");
                    
                    let index_iter_vars = vec![index_str_0, index_str_1, index_str_2, index_str_3];

                    let load_access = Accessor {
                        access_type : MemAccess::Read,
                        array_name : match array_var.operation().get_op() {
                            MLIROps::DBVar(ix) => format!("DB{}", ix.arg_pos),
                            _ => sanitize_mlir_to_isl(&array_var.to_string()),
                        },
                        iterators : index_iter_vars,
                    };

                    mem_accesses.push(load_access);
                }

                MLIROps::Store4D => { // Store A i j k l x
                    let array_var = &rec_expr_slice[usize::from(curr_node.args()[0])];
                    let index_recexpr_0 = top_rec_expr.extract(curr_node.args()[1]);
                    let index_recexpr_1 = top_rec_expr.extract(curr_node.args()[2]);
                    let index_recexpr_2 = top_rec_expr.extract(curr_node.args()[3]);
                    let index_recexpr_3 = top_rec_expr.extract(curr_node.args()[4]);
                    let next_pos = usize::from(curr_node.args()[5]); // this is the assignment variable

                    let index_str_0 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_0)).to_string());
                    let index_str_1 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_1)).to_string());
                    let index_str_2 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_2)).to_string());
                    let index_str_3 = sanitize_mlir_to_isl(&Pretty(&Expr::from(index_recexpr_3)).to_string());

                    assert!(matches!(array_var.operation().get_op(), MLIROps::Variable( _ ) | MLIROps::DBVar(_)), "Array Name is not a Variable or DBVar!");
                    
                    let index_iter_vars = vec![index_str_0, index_str_1, index_str_2, index_str_3];

                    let store_access = Accessor {
                        access_type : MemAccess::Write,
                        array_name : match array_var.operation().get_op() {
                            MLIROps::DBVar(ix) => format!("DB{}", ix.arg_pos),
                            _ => sanitize_mlir_to_isl(&array_var.to_string()),
                        },
                        iterators : index_iter_vars,
                    };

                    mem_accesses.push(store_access);
                    loop_subexprs.insert(next_pos);
                }    
            
                _ => { // for things that are not loops/mem access we just need to traverse there children nodes
                    let sub_expr_ids = curr_node.args();
                    let sub_expr_nodes = sub_expr_ids.iter().map(|&expr_id|
                        usize::from(expr_id)
                    ); // iterator of each sub AstNode to be visited
                    // if leaf will not add any

                    loop_subexprs.extend(sub_expr_nodes);
                }

            }

            expr_traverser+=1;
        }

        let poly = PolyIR::new(self.ctx, loop_iterators, mem_accesses);
        (poly, visited_loops)
    }

    pub fn add_from_MLIRLang_recexpr(&mut self, rec_expr : &RecExpr<AstNode<MLIRLang>>) { // Need to Move into a Context Manager
        // find the for loops in the rec_expr to get the iterator details

        // /* [
        // Expr(AstNode { operation: ForLoop, args: [
        //                                             Expr(AstNode { operation: Variable("i"), args: [] }), 
        // Expr(AstNode { operation: Constant(0), args: [] }), 
        // Expr(AstNode { operation: Constant(24), args: [] }),
        // Expr(AstNode { operation: Constant(1), args: [] }), 
        // Expr(AstNode { operation: Store, args: [Expr(AstNode { operation: Variable("A"), args: [] }), Expr(AstNode { operation: Variable("i"), args: [] }), Expr(AstNode { operation: Variable("i"), args: [] })] })] }), Expr(AstNode { operation: ForLoop, args: [Expr(AstNode { operation: Variable("x"), args: [] }), Expr(AstNode { operation: Constant(0), args: [] }), Expr(AstNode { operation: Constant(8), args: [] }), Expr(AstNode { operation: Constant(1), args: [] }), Expr(AstNode { operation: Load, args: [Expr(AstNode { operation: Variable("B"), args: [] }), Expr(AstNode { operation: Variable("x"), args: [] })] })] })]
        
        // */
        
        // let mut loop_manager = Self::new();
        // let ctx = self.get_ctx()

        let mut visited_loops = HashSet::default();
        let rec_expr_slice = rec_expr.as_ref();
        
        for (i, e) in rec_expr_slice.iter().enumerate().rev() {
            if matches!(e.operation().get_op(), MLIROps::ForLoop | MLIROps::YieldForLoop) && !visited_loops.contains(&i) {
                    let (poly_loop, visited) = self.make_poly_loop_from_recexpr(i, rec_expr);
                    
                    info!("Found Loop : {}", poly_loop);
                    
                    self.add_loop(poly_loop);
                    visited_loops.extend(visited);
                } // Recurse through the for loops to get the loop details
                // _ => {}
        }
        // // Stores are the writes and give array name and idx
        // // Loads are the reads and give array name and idx 
        // // new( ... )
        // todo!()
    }

    // TODO;
    pub fn group_loops(&mut self) {
        let mut loop_groups: Vec<LoopGrouping> = vec![];
        // let mut working_loop_group;
        // Sort loops by iterator_vars length in descending order
        let front = self.front.clone();
        let mut sorted_loops: Vec<(&String, &mut PolyIR)> = self.loops.iter_mut()
            .collect();
        sorted_loops.sort_by(|(_, a), (_, b)| b.iterator_vars.len().cmp(&a.iterator_vars.len()));
        // Loops of equal depth otherwise keep the map's iteration order, and
        // the first loop to open a group becomes its reference: every other
        // member is aligned to the reference's loop order. `front` moves the
        // named loops ahead of the others of their depth (stable), so the
        // caller can choose the reference (see `reference_candidates`).
        if !front.is_empty() {
            let rank = |n: &str| front.iter().position(|f| f == n).unwrap_or(usize::MAX);
            sorted_loops.sort_by(|(na, a), (nb, b)| {
                b.iterator_vars.len().cmp(&a.iterator_vars.len())
                    .then(rank(na.as_str()).cmp(&rank(nb.as_str())))
            });
        }
        
        for (loop_name, poly_loop) in sorted_loops {
            let mut existing_group = false;
            let loop_schedule = poly_loop.get_schedule();
            // let loop_constraints = unsafe {isl_schedule_constraints_apply(sc, umap)}
            // let loop_coincidence = unsafe {isl_schedule_constraints_get_coincidence(loop_constraints)};
            // let loop_validity = unsafe {isl_schedule_constraints_get_validity(loop_constraints)};

            // unsafe { let unroll_str = isl_union_map_to_str(loop_coincidence);
            // println!("Computed Unroll: {}", CStr::from_ptr(unroll_str).to_string_lossy()); }

            // unsafe { let valid_str = isl_union_map_to_str(loop_validity);
            // println!("Computed Validity: {}", CStr::from_ptr(valid_str).to_string_lossy()); }


            for working_loop_group in &mut loop_groups {
                let added_loop = working_loop_group.try_add(poly_loop, loop_name);
                existing_group |= added_loop; // if any add to any (true) exisiting group will be true
                            // if !added_loop { // if cannot add this next loop
            //     loop_groups.push(working_loop_group); // add the old group
            //     working_loop_group = LoopGrouping::new(poly_loop); //
            // }
            }
            
            if !existing_group {
                let new_loop_group = LoopGrouping::new(poly_loop, loop_name); //
                loop_groups.push(new_loop_group); // add the old group
            }

            // let added_loop = working_loop_group.try_add(poly_loop); // keep growing the current loop_group

            // if !added_loop { // if cannot add this next loop
            //     loop_groups.push(working_loop_group); // add the old group
            //     working_loop_group = LoopGrouping::new(poly_loop); //
            // }

            // cyce

        }

        self.loop_groups = loop_groups;
        // loop_groups
    } // assign all loops into groups and set it

    pub fn unroll_from_schedules(&mut self) -> HashMap<String, i32> {
        // let mut printer = unsafe {isl_printer_to_str(self.ctx)};
        let mut all_loop_coincidence = HashMap::default();

        for (loop_name, loop_poly) in &mut self.loops{
            let sched = loop_poly.get_schedule();
            let schedule_string = unsafe {
                let raw_ptr = isl_schedule_to_str(sched);
                CStr::from_ptr(raw_ptr).to_string_lossy().into_owned()
            };

            // printer = unsafe {isl_printer_print_schedule(printer,sched)};
            // let result_str = unsafe{
            //     let raw_ptr = isl_printer_get_str(printer);
            //     CStr::from_ptr(raw_ptr).to_string_lossy().into_owned()
            //     // Cst::from_raw(isl_printer_get_str(printer)).into_string().expect("into_string() call failed -- NULL string?")
            // }; // Convert to Rust String if needed
            // println!("loop : {loop_name} -- schedule info : {result_str}");

            // let var_coincidence = LoopAnalysisManager::extract_variable_coincidence(&schedule_string);
            // println!("Loop {}: {:?}", loop_name, var_coincidence);
            
            // Create mapping from loop child names to coincidence values
            let loop_name_to_coincidence = LoopAnalysisManager::create_loop_name_coincidence_map(&schedule_string, &loop_poly.children_ids);
            // println!("Loop {} name to coincidence mapping: {:?}", loop_name, loop_name_to_coincidence);
            
            // Add all mappings to the accumulated HashMap
            all_loop_coincidence.extend(loop_name_to_coincidence);
        }
        
        all_loop_coincidence
    }

    #[must_use] 
    pub fn extract_variable_coincidence(schedule_str: &str) -> Vec<(String, i32)> {
        // Parse a schedule string like:
        // { domain: "{ [i, j] : 0 <= i <= 3 and 0 <= j <= 3 }", child: { schedule: "[{ [i, j] -> [(j)] }, { [i, j] -> [(i)] }]", permutable: 1, coincident: [ 1, 0 ] } }
        // Or without coincident field:
        // { domain: "{ [z] : 0 <= z <= 3 }", child: { schedule: "[{ [z] -> [(z)] }]", permutable: 1 } }
        
        let mut result = Vec::new();
        
        // Extract the schedule mappings
        if let Some(schedule_start) = schedule_str.find("schedule: \"[") {
            let schedule_part = &schedule_str[schedule_start + 12..];
            if let Some(schedule_end) = schedule_part.find("]\"") {
                let schedule_mappings = &schedule_part[..schedule_end];
                
                // Parse each mapping to extract variable names in order
                let mappings: Vec<&str> = schedule_mappings
                    .split("}, {")
                    .map(|s| s.trim_start_matches('{').trim_end_matches('}'))
                    .collect();
                
                // Extract coincident array if it exists, otherwise default to 0 for all variables
                let coincident_values: Vec<i32> = if let Some(coincident_start) = schedule_str.find("coincident: [") {
                    let coincident_part = &schedule_str[coincident_start + 13..];
                    if let Some(coincident_end) = coincident_part.find(']') {
                        let coincident_str = &coincident_part[..coincident_end];
                        coincident_str
                            .split(',')
                            .map(|s| s.trim().parse().unwrap_or(0))
                            .collect()
                    } else {
                        vec![0; mappings.len()]
                    }
                } else {
                    // No coincident field found, default all to 0
                    vec![1; mappings.len()]
                };
                
                for (idx, mapping) in mappings.iter().enumerate() {
                    // Extract variable from mapping like "[i, j] -> [(j)]" or "[z] -> [(z)]"
                    if let Some(arrow_pos) = mapping.find("->") {
                        let target_part = &mapping[arrow_pos + 2..].trim();
                        if target_part.starts_with("[(") && target_part.ends_with(")]") {
                            let var_part = &target_part[2..target_part.len()-2];
                            let var_name = var_part.trim().to_string();
                            
                            let coincident_val = coincident_values.get(idx).copied().unwrap_or(0);
                            result.push((var_name, coincident_val));
                        }
                    }
                }
            }
        }
        
        result
    }

    #[must_use] 
    pub fn create_loop_name_coincidence_map(schedule_str: &str, children_ids: &[String]) -> HashMap<String, i32> {
        // Extract the schedule mappings to get the variable order from the domain [i, j, k, ...]
        let mut result = HashMap::default();
        
        if let Some(domain_start) = schedule_str.find("domain: \"{ [") {
            let domain_part = &schedule_str[domain_start + 12..];
            if let Some(domain_end) = domain_part.find(']') {
                let domain_vars = &domain_part[..domain_end];
                
                // Parse variable names from domain like "i, j, k"
                let var_names: Vec<String> = domain_vars
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect();
                
                // Extract coincident array if it exists
                let coincident_values: Vec<i32> = if let Some(coincident_start) = schedule_str.find("coincident: [") {
                    let coincident_part = &schedule_str[coincident_start + 13..];
                    if let Some(coincident_end) = coincident_part.find(']') {
                        let coincident_str = &coincident_part[..coincident_end];
                        coincident_str
                            .split(',')
                            .map(|s| s.trim().parse().unwrap_or(0))
                            .collect()
                    } else {
                        vec![0; var_names.len()]
                    }
                } else {
                    // No coincident field found, default all to 0
                    vec![1; var_names.len()]
                };
                
                // Map loop child names to coincidence values based on variable order
                // The order in children_ids corresponds to the order in the domain [i, j, k, ...]
                for (idx, child_name) in children_ids.iter().enumerate() {
                    if idx < coincident_values.len() {
                        result.insert(child_name.clone(), coincident_values[idx]);
                    } else {
                        result.insert(child_name.clone(), 0);
                    }
                }
            }
        }
        
        result
    }

    /// Put `names` first among loops of equal depth in `group_loops`.
    pub fn set_front(&mut self, names: &[String]) {
        self.front = names.to_vec();
    }

    /// Loops that could serve as their group's reference instead of the
    /// current one: the other members of every group whose members do not
    /// all share the reference's loop order. (Where every alignment is the
    /// identity, the choice of reference changes nothing.) Call after
    /// `group_loops` and before `loop_tiling_reordering`.
    #[must_use]
    pub fn reference_candidates(&self) -> Vec<String> {
        let mut out = vec![];
        for g in &self.loop_groups {
            let differs = g.loop_aligned_ordering.values().any(|ord| {
                ord.iter().enumerate().any(|(i, p)| matches!(p, Some(q) if *q != i))
            });
            if differs {
                out.extend(g.loop_aligned_ordering.keys().skip(1).cloned());
            }
        }
        out
    }

    pub fn display_loop_groups(&mut self) {
        println!("Mapping map a loop name onto the base of the group, with index (nest depth in loop) -> val (nest depth in base loop)");
        for loop_group in &self.loop_groups {
            println!("Group -- ");
            for (loop_name, index) in &loop_group.loop_aligned_ordering {
                println!("Loop {loop_name} : {index:?}");
            }
        }
    }

    /// Per loop nest, print what each analysis phase
    /// leaves of the loop-transformation space. Purely a report; changes no behaviour.
    pub fn prune_report(&mut self, loop_transforms: &HashMap<String, (Vec<String>, Vec<usize>, Vec<usize>)>) {
        let mut names: Vec<String> = self.loops.keys().cloned().collect();
        names.sort();
        for loop_name in names {
            let loop_poly = self.loops.get_mut(&loop_name).unwrap();
            let depth = loop_poly.iterator_vars.len();
            let ranges = loop_poly.get_ranges();
            let sched = loop_poly.get_schedule();
            let schedule_string = unsafe {
                let raw_ptr = isl_schedule_to_str(sched);
                CStr::from_ptr(raw_ptr).to_string_lossy().into_owned()
            };
            let group = self.loop_groups.iter().position(|g| g.loop_aligned_ordering.contains_key(&loop_name));
            let group_size = group.map(|g| self.loop_groups[g].loop_aligned_ordering.len());
            let (tiles, reorder) = match loop_transforms.get(&loop_name) {
                Some((_, t, r)) => (Some(t.clone()), Some(r.clone())),
                None => (None, None),
            };
            println!("pla_nest: name={loop_name} depth={depth} ranges={ranges:?} group={group:?} group_size={group_size:?} tiles={tiles:?} reorder={reorder:?} schedule={schedule_string}");
        }
    }

    pub fn loop_tiling_reordering(&mut self) -> HashMap<String, (Vec<String>, Vec<usize>, Vec<usize>)> {
        
        let mut out_map = HashMap::default();
        
        // #[cfg(debug_assertions)]
        // self.display_loop_groups();

        for loop_group in &mut self.loop_groups {
            // ok we will make a vec of tiles which is what the tile size is for each loop_iter in the main loop
            let mut tiles: Vec<usize> = vec![]; 
            let mut max_bounds: Vec<usize> = vec![]; 

            for (loop_name, reorder_index) in &loop_group.loop_aligned_ordering {
                let poly_loop = self.loops.get(loop_name).expect("Loop in Group not in Manager!!");
                let loop_bounds = poly_loop.get_ranges();
                if let Some(int_loop_bounds) = loop_bounds {
                    let exist_reorder = reorder_index.iter()
                    .filter_map(|x| *x).collect_vec();

                    // Extend int_loop_bounds to match max_len by padding with 0s
                    // let mut int_loop_bounds = int_loop_bounds;
                    // int_loop_bounds.resize(loop_group.max_len, 0);
                    
                    // println!("Loop Bounds: {} {exist_reorder:?}");
                    let reordered_loop_bounds = permute_vec(&int_loop_bounds, exist_reorder.as_slice(), 0, loop_group.max_len);

                    // println!{"Reorderd For Tile Fusion: {reordered_loop_bounds:?}"}

                    tiles = gcd_combine_vec(&tiles, &reordered_loop_bounds);
                    max_bounds = max_combine_vec(&max_bounds, &reordered_loop_bounds);
                }
            }

            // if the gcd is 1 anywhere that means we cannot tile 
            // We need to make our tile/reorder is [1, 1, P, Q, R, ....] i.e loops that will tile are pushed internally
            // This is making sure the GCD/tiles vector is sorted 
            // The arg mapping for sorting must then be applied as a permutation on all the reorder_indexes in loop_group

            // Create a vector of pairs (value, original index)
            let mut indexed_tiles: Vec<(usize, usize)> = tiles.iter()
                .enumerate()
                .map(|(idx, &val)| (val, idx))
                .collect();



            // Sort with all 1s first, then other values in descending order
            // indexed_tiles.sort_by(|a, b| {
            //     if a.0 == 1 && b.0 != 1 {
            //         std::cmp::Ordering::Less
            //     } else if a.0 != 1 && b.0 == 1 {
            //         std::cmp::Ordering::Greater
            //     } else {
            //         // For non-1 values, sort in descending order
            //         b.0.cmp(&a.0)
            //     }
            // });
            indexed_tiles.sort_by(|a, b| {
                if a.0 == 1 && b.0 != 1 {
                    std::cmp::Ordering::Less
                } else if a.0 != 1 && b.0 == 1 {
                    std::cmp::Ordering::Greater
                } else if a.0 == max_bounds[a.1] && b.0 != max_bounds[b.1] {
                    std::cmp::Ordering::Less
                } else if a.0 != max_bounds[a.1] && b.0 == max_bounds[b.1] {
                    std::cmp::Ordering::Greater
                } else {
                    // For remaining values, sort in descending order
                    b.0.cmp(&a.0)
                }
            });


            // Extract the sorted values and the permutation that was applied
            let sorted_tiles: Vec<usize> = indexed_tiles.iter().map(|&(val, _)| val).collect();
            let tile_permutation: Vec<usize> = indexed_tiles.iter().map(|&(_, idx)| idx).collect();

            let mut format_tile_permuatation = vec![0; tile_permutation.len()];

            for (pos, p) in tile_permutation.iter().enumerate() {
                format_tile_permuatation[*p] = pos;
            }

            // println!("Sorted Tiles: {sorted_tiles:?}");
            // println!("Tile Permute: {format_tile_permuatation:?}");

            // Replace the original tiles vector with the sorted one
            tiles = sorted_tiles;

            // Now we need to apply this permutation to all the reorder indices in the loop group
            loop_group.apply_permutation(&format_tile_permuatation);

            for (loop_name, reorder_index) in &loop_group.loop_aligned_ordering {
                let poly_loop = self.loops.get(loop_name).expect("Loop in Group not in Manager!!");
                // need to permute back the tile
                // println!("In {loop_name} Tile: {reordered_tiles:?}");
                let loop_bounds = poly_loop.get_ranges();
                
                // need to work out the true reorder which is done by comparing with gcd
                // compare the loop_bound and tile, if the same then no tile
                if let Some(int_loop_bounds) = loop_bounds {

                    // let int_loop_bounds = permute_vec(&int_loop_bounds, &tile_permutation, 0, (&int_loop_bounds).len());
                    
                    let exist_reorder = reorder_index.iter()
                    .filter_map(|x| *x).collect_vec();
                                        
                    let mut reordered_tiles = permute_vec_back(&tiles, &exist_reorder);
                    reordered_tiles.resize(int_loop_bounds.len(), 0);

                    // println!("Int Loop Bounds: {int_loop_bounds:?}, Tiles: {reordered_tiles:?}");

                    let will_tile = reordered_tiles.iter().zip(int_loop_bounds.iter()).map(|(tile, bound)| tile != bound && *tile > 1).collect_vec();

                    // println!("Reorder Index - {loop_name} : {exist_reorder:?} : {will_tile:?}");
                    let true_reorder = get_true_order(exist_reorder.clone(), will_tile);
                    out_map.insert(loop_name.to_owned(), (poly_loop.children_ids.clone(), reordered_tiles.clone(), true_reorder.clone()));
                }
                
            }
        }

        out_map
    }

}

impl Debug for LoopAnalysisManager {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "CTX has loops: {:?}", self.loops)
    }
}

// pub fn polyhedral<Op>(exprs: Vec<Expr<Op>>)
// where
//     Op: Teachable + std::fmt::Debug + Clone + Arity + std::hash::Hash + Ord,
// {
//     let initial_expr= combine_exprs(exprs.clone());

//     let ctx = Context::alloc();
//     // println!("{initial_expr:?}");

    
// }