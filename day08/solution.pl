use strict;
use warnings;

my ($seed, $start, $len);

open my $fh, '<', 'input.txt' or die $!;

while (my $line = <$fh>) {
    chomp $line;

    if    ($line =~ /^Seed:\s*(\w+)/)            { $seed  = $1; }
    elsif ($line =~ /^Password start:\s*(\d+)/)  { $start = $1; }
    elsif ($line =~ /^Password length:\s*(\d+)/) { $len   = $1; }
}

close $fh;

die "invalid input\n" unless defined $seed && defined $start && defined $len;

# Length after step n is L + n(n+1)/2. A letter appended in step n at
# offset k was copied from index (n-1) + (n-1-k), so each position can be
# traced back into the seed without building the string.
sub letter_at {
    my ($p) = @_;
    my $l = length $seed;

    while ($p >= $l) {
        my $n = int(sqrt(2 * ($p - $l)));
        $n = 1 if $n < 1;
        $n++ while $l + $n * ($n + 1) / 2 <= $p;
        $n-- while $n > 1 && $l + ($n - 1) * $n / 2 > $p;

        my $k = $p - ($l + ($n - 1) * $n / 2);
        $p = 2 * ($n - 1) - $k;
    }

    return substr($seed, $p, 1);
}

sub password {
    my ($s) = @_;
    return join '', map { letter_at($s - 1 + $_) } 0 .. $len - 1;
}

print "Part 1: ", password($start), "\n";
print "Part 2: ", password($start + 100000000000000), "\n";
