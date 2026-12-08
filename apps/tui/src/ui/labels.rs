use std::collections::{BTreeSet, HashMap};

use super::shorten::{cells, first_difference, keep_end, keep_from};

const GAP: &str = "…";

pub fn row_labels(names: &[&str], width: usize) -> Vec<String> {
    let parts: Vec<Vec<&str>> = names.iter().map(|name| name.split('/').collect()).collect();
    let mut kept: Vec<BTreeSet<usize>> = parts
        .iter()
        .map(|parts| BTreeSet::from([parts.len() - 1]))
        .collect();
    loop {
        let labels: Vec<String> = names
            .iter()
            .zip(&parts)
            .zip(&kept)
            .map(|((name, parts), kept)| label(name, parts, kept, width))
            .collect();
        if !keep_differences(&parts, &labels, &mut kept) {
            return show_differences(names, labels, width);
        }
    }
}

fn show_differences(names: &[&str], mut labels: Vec<String>, width: usize) -> Vec<String> {
    let mut groups: HashMap<&str, Vec<usize>> = HashMap::new();
    for (row, label) in labels.iter().enumerate() {
        groups.entry(label.as_str()).or_default().push(row);
    }
    let shortened: Vec<(usize, String)> = groups
        .into_values()
        .filter(|rows| rows.len() > 1)
        .flat_map(|rows| {
            let group: Vec<&str> = rows.iter().map(|row| names[*row]).collect();
            rows.into_iter().filter_map(move |row| {
                first_difference(names[row], &group)
                    .map(|start| (row, keep_from(names[row], start, width)))
            })
        })
        .collect();
    for (row, label) in shortened {
        labels[row] = label;
    }
    labels
}

fn keep_differences(parts: &[Vec<&str>], labels: &[String], kept: &mut [BTreeSet<usize>]) -> bool {
    let mut groups: HashMap<&str, Vec<usize>> = HashMap::new();
    for (row, label) in labels.iter().enumerate() {
        groups.entry(label.as_str()).or_default().push(row);
    }
    let mut changed = false;
    for mut rows in groups.into_values().filter(|rows| rows.len() > 1) {
        rows.sort_by(|a, b| parts[*a].iter().rev().cmp(parts[*b].iter().rev()));
        for pair in rows.windows(2) {
            let (a, b) = (&parts[pair[0]], &parts[pair[1]]);
            let shared = a
                .iter()
                .rev()
                .zip(b.iter().rev())
                .take_while(|(left, right)| left == right)
                .count();
            for (row, own) in [(pair[0], a), (pair[1], b)] {
                if let Some(index) = own.len().checked_sub(shared + 1) {
                    changed |= kept[row].insert(index);
                }
            }
        }
    }
    changed
}

fn label(name: &str, parts: &[&str], kept: &BTreeSet<usize>, width: usize) -> String {
    if cells(name) <= width {
        return name.to_string();
    }
    let mut kept = kept.clone();
    for index in (0..parts.len()).rev() {
        if kept.contains(&index) {
            continue;
        }
        let mut wider = kept.clone();
        wider.insert(index);
        if cells(&join(parts, &wider)) > width {
            break;
        }
        kept = wider;
    }
    let joined = join(parts, &kept);
    if cells(&joined) <= width {
        return joined;
    }
    let last = parts.len() - 1;
    let head = join(&parts[..last], &kept);
    if head.is_empty() || head == GAP {
        return keep_end(name, width);
    }
    let room = width.saturating_sub(cells(&head) + 1);
    if room < 2 {
        return keep_end(&joined, width);
    }
    format!("{head}/{}", keep_end(parts[last], room))
}

fn join(parts: &[&str], kept: &BTreeSet<usize>) -> String {
    let mut shown: Vec<&str> = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        if kept.contains(&index) {
            shown.push(part);
        } else if shown.last() != Some(&GAP) {
            shown.push(GAP);
        }
    }
    shown.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distinct(labels: &[String]) -> bool {
        labels.iter().collect::<BTreeSet<_>>().len() == labels.len()
    }

    #[test]
    fn leaves_names_that_fit() {
        assert_eq!(
            row_labels(&["bank", "work/github"], 20),
            vec!["bank", "work/github"]
        );
    }

    #[test]
    fn keeps_the_end_when_the_end_is_enough() {
        let labels = row_labels(
            &[
                "accounts/finance/production/identity-provider/admin-eu",
                "accounts/finance/production/identity-provider/admin-us",
            ],
            38,
        );
        assert_eq!(
            labels,
            vec![
                "…/identity-provider/admin-eu",
                "…/identity-provider/admin-us"
            ]
        );
    }

    #[test]
    fn keeps_the_first_folder_when_only_it_differs() {
        let labels = row_labels(
            &[
                "personal/production/services/team-shared/github",
                "work/production/services/team-shared/github",
            ],
            38,
        );
        assert_eq!(
            labels,
            vec![
                "personal/…/services/team-shared/github",
                "work/…/services/team-shared/github"
            ]
        );
    }

    #[test]
    fn keeps_a_differing_folder_from_the_middle_of_a_deep_path() {
        let prefix = "department/account-management/production/customer-identity-provider/retail-banking/administrator-tools/managed-credential-rotation/compliance-audit-service/customer-account-directory";
        let suffix = "primary/customer-identity-provider-admin-password";
        let eu = format!("{prefix}/eu/{suffix}");
        let us = format!("{prefix}/us/{suffix}");
        let labels = row_labels(&[&eu, &us, "bank"], 30);
        assert_eq!(labels[0], "…/eu/…/…rovider-admin-password");
        assert_eq!(labels[1], "…/us/…/…rovider-admin-password");
        assert_eq!(labels[2], "bank");
        assert!(labels.iter().all(|label| cells(label) <= 30));
    }

    #[test]
    fn keeps_wide_basenames_apart() {
        let folder = "賬戶".repeat(12);
        let eu = format!("accounts/{folder}/admin-eu");
        let us = format!("accounts/{folder}/admin-us");
        let labels = row_labels(&[&eu, &us], 30);
        assert!(distinct(&labels));
        assert!(labels[0].ends_with("admin-eu") && labels[1].ends_with("admin-us"));
        assert!(labels.iter().all(|label| cells(label) <= 30));
    }

    #[test]
    fn keeps_the_differing_text_inside_a_long_basename() {
        let labels = row_labels(
            &[
                "work/customer-identity-provider-production-administrator-credential-password",
                "work/customer-identity-provider-staging-administrator-credential-password",
                "bank",
            ],
            30,
        );
        assert_eq!(
            labels,
            vec![
                "…production-administrator-cre…",
                "…staging-administrator-creden…",
                "bank"
            ]
        );
    }

    #[test]
    fn handles_names_that_are_suffixes_of_others() {
        let labels = row_labels(&["very-long-folder-name/github", "github"], 12);
        assert_eq!(labels, vec!["…/github", "github"]);
        assert!(distinct(&labels));
    }
}
