      - name: Check dependencies' licences against Muniment's allow-list
        uses: EmbarkStudios/cargo-deny-action@bb119f768ea239e765aeaef5769558d4f21213aa # v2.1.5
        with:
          command-arguments: licenses
