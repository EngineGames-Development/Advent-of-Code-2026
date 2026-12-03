
use strict;
use warnings;

open my $fh, '<', 'input.txt' or die "Cannot open input.txt: $!";

my %trees;
my $y = 0;

while (my $line = <$fh>) {
    chomp $line;

    my @chars = split //, $line;

    for my $x (0 .. $#chars) {
        $trees{"$x,$y"} = 1 if $chars[$x] eq '#';
    }

    $y++;
}

close $fh;

sub count_squares {
    my ($rotated) = @_;
    my @points = map { [split /,/] } keys %trees;
    my $count = 0;

    for my $i (0 .. $#points) {
        for my $j ($i + 1 .. $#points) {
            my ($x1, $y1) = @{$points[$i]};
            my ($x2, $y2) = @{$points[$j]};

            my $dx = $x2 - $x1;
            my $dy = $y2 - $y1;

            next if !$rotated && $dx != 0 && $dy != 0;

            for my $sign (-1, 1) {
                my $px = -$dy * $sign;
                my $py = $dx * $sign;

                my $corner1 = ($x1 + $px) . "," . ($y1 + $py);
                my $corner2 = ($x2 + $px) . "," . ($y2 + $py);

                $count++ if exists $trees{$corner1}
                         && exists $trees{$corner2};
            }
        }
    }

    return $count / 4;
}

print "Part 1: ", count_squares(0), "\n";
print "Part 2: ", count_squares(1), "\n";
