use strict;
use warnings;

sub min_period {
    my ($s) = @_;
    my $n = length($s);

    my @known;
    while ($s =~ /([A-Za-z])/g) {
        push @known, [ $-[0], $1 ];
    }

    for my $p (1 .. $n) {
        my @seen;
        my $valid = 1;

        for my $entry (@known) {
            my ($i, $c) = @$entry;
            my $r = $i % $p;

            if (!defined $seen[$r]) {
                $seen[$r] = $c;
            } elsif ($seen[$r] ne $c) {
                $valid = 0;
                last;
            }
        }

        return $p if $valid;
    }

    return $n;
}

my $part1 = 0;
my $giant = "";

while (my $line = <STDIN>) {
    $line =~ s/\s+//g;
    next if $line eq "";

    $part1 += min_period($line);
    $giant .= $line;
}

my $part2 = min_period($giant);

print "Part 1: $part1\n";
print "Part 2: $part2\n";
