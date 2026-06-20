pub fn strtok<'a, 'b>(s: &'a mut &'b str, delimiter: char) -> &'b str
where
    'b: 'a,
{
    if let Some(i) = s.find(delimiter) {
        let prefix = &s[..i];
        let suffix = &s[(i + delimiter.len_utf8())..];
        *s = suffix;
        prefix
    } else {
        let prefix = *s;
        *s = "";
        prefix
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        fn check_is_static(_: &'static str) {}
        let mut x = "hello world";
        check_is_static(x);
        let hello = strtok(&mut x, ' ');
        assert_eq!(hello, "hello");
        assert_eq!(x, "world");
    }

    // fn foo<'a>(s: &mut &'a str, x: &'a str) {
    //     *s = x;
    // }

    // #[test]
    // fn test2(){
    //     // let mut x : &'static str = "hello wolrd";
    //     // let z : String = String::new();
    //     // foo(&mut x, &z);
    //     // drop(z);
    //     // println!("{}", x);

    //     let x = Box::new(true);
    //     let x: &'static mut bool = Box::leak(x);
    //     let mut y = true;
    //     let mut z = &mut y;
    //     z = x;

    // }
}
