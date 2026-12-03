use strict;
use warnings;

open my $fh, '<', 'input.txt' or die $!;
my @lines = <$fh>;
chomp @lines;

my %tree;
my @trees;

for my $r (0 .. $#lines) {
    my @chars = split //, $lines[$r];
    for my $c (0 .. $#chars) {
        if ($chars[$c] eq '#') {
            $tree{"$r,$c"} = 1;
            push @trees, [$r, $c];
        }
    }
}

my $squares = 0;

for my $p1 (@trees) {
    for my $p2 (@trees) {
        my ($r1, $c1) = @$p1;
        my ($r2, $c2) = @$p2;

        next if $r1 == $r2 && $c1 == $c2;

        my $down  = $r2 - $r1;
        my $right = $c2 - $c1;

        my $r3 = $r2 + $right;
        my $c3 = $c2 - $down;

        my $r4 = $r1 + $right;
        my $c4 = $c1 - $down;

        if ($tree{"$r3,$c3"} && $tree{"$r4,$c4"}) {
            $squares++;
        }
    }
}

print $squares / 4, "\n";
