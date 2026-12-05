/*
 * Day 5, golfed by claude. 
 * The last line of this file is the whole program (291 bytes).
 *
 *   cc -w -o target/day05_golf src/bin/day05.c
 *   ./target/day05_golf < 05/input
 *
 * It prints part 1, then part 2. Run it with no arguments: main(d) uses the
 * argument count, 1, as the first pass number. -w hides gcc's warnings about
 * the old-style C (no types, no #includes, gets).
 *
 * How it works:
 *   b[n]  the pass in which display n was first reached, 0 = never
 *   d     the pass: press every button on the displays found in the last one
 *   y     sum of every display found so far; x keeps its value after pass 3
 *   s, p  the input text. Nothing is parsed: each '[' is acted on as it is
 *         met, using c and e, the two characters after it minus '0'
 *
 *   c < 0, ~c != 0   [*7]     n*e
 *   c < 0, ~c == 0   [/2]     n/e
 *   c == 50          [bksp]   n/10
 *   e%5 == 0         [5]      n*10+c   (only ']' gives e%5 == 0)
 *   otherwise        [1->9]   g in base 9-e%2 = 10, swapping digit c for p[3]
 *                    [oct]    g in base 9-e%2 = 8; c is 63, so nothing swaps
 *
 * g(n) rebuilds n digit by digit: read in base e, written back in base 10.
 * A result over 9999 is ignored, which is the four digit rule. Part 1 never
 * gets that high.
 */
char s[99],*p;b[10000],x,y,c,e,n;g(n){return n<e?n-c?n:p[3]-48:g(n/e)*10+g(n%e);}main(d){for(gets(s),*b=1;d<1e4;x=d++-3?x:y)for(n=1e4;n--;)for(p=s;c=b[n]-d?0:*p++;)c-91||(c=*p-48,e=p[1]-48,c=c<0?~c?n*e:n/e:c-50?e%5?g(n,e=9-e%2):n*10+c:n/10,c<1e4&&!b[c]?y+=c,b[c]=d+1:0);printf("%d %d",x,y);}