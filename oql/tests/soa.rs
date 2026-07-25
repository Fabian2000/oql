//! Tests for collecting query output into a struct-of-arrays container.
//!
//! `oql!` returns a plain iterator, so `.collect()` accepts any
//! `FromIterator` target, including column-oriented layouts.

use oql::oql;

/// Column-oriented result: one `Vec` per output field.
#[derive(Default, Debug, PartialEq)]
struct ReportColumns {
    order_id: Vec<u32>,
    customer_name: Vec<&'static str>,
}

impl FromIterator<(u32, &'static str)> for ReportColumns {
    fn from_iter<I: IntoIterator<Item = (u32, &'static str)>>(iter: I) -> Self {
        let mut out = ReportColumns::default();
        for (id, name) in iter {
            out.order_id.push(id);
            out.customer_name.push(name);
        }
        out
    }
}

#[test]
fn join_collects_into_soa() {
    // Two customer records share the same id; the join emits two rows,
    // stored column-wise in the container.
    #[derive(Clone)]
    struct Order { id: u32, customer_id: u32 }
    #[derive(Clone)]
    struct Customer { id: u32, name: &'static str }

    let orders = vec![Order { id: 1, customer_id: 10 }];
    let customers = vec![
        Customer { id: 10, name: "Anna" },
        Customer { id: 10, name: "Ann" },
    ];

    let out: ReportColumns = oql! {
        from o in orders
        join c in customers on o.customer_id == c.id
        select (o.id, c.name)
    }
    .collect();

    assert_eq!(out.order_id, vec![1, 1]);
    assert_eq!(out.customer_name, vec!["Anna", "Ann"]);
}

#[test]
fn filter_and_sort_collect_into_soa() {
    // `where` and `orderby` run before the collect; the container
    // receives rows in final order.
    let numbers = vec![3, 1, 4, 1, 5, 9, 2, 6];

    #[derive(Default)]
    struct Columns {
        value: Vec<i32>,
        squared: Vec<i32>,
    }

    impl FromIterator<(i32, i32)> for Columns {
        fn from_iter<I: IntoIterator<Item = (i32, i32)>>(iter: I) -> Self {
            let mut out = Columns::default();
            for (v, s) in iter {
                out.value.push(v);
                out.squared.push(s);
            }
            out
        }
    }

    let out: Columns = oql! {
        from n in numbers
        where n % 2 == 0
        orderby n
        select (n, n * n)
    }
    .collect();

    assert_eq!(out.value, vec![2, 4, 6]);
    assert_eq!(out.squared, vec![4, 16, 36]);
}
